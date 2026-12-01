
# UpdateSharedStep

Partial update. When `lines` is present, all existing lines are replaced.

## Properties

Name | Type
------------ | -------------
`description` | string
`lines` | [Array&lt;CreateSharedStepLine&gt;](CreateSharedStepLine.md)
`name` | string

## Example

```typescript
import type { UpdateSharedStep } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "lines": null,
  "name": null,
} satisfies UpdateSharedStep

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateSharedStep
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


