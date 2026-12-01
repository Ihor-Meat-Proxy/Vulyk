
# CreateApiToken


## Properties

Name | Type
------------ | -------------
`name` | string
`permissions` | Array&lt;string&gt;
`project_id` | string

## Example

```typescript
import type { CreateApiToken } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "name": null,
  "permissions": null,
  "project_id": null,
} satisfies CreateApiToken

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateApiToken
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


