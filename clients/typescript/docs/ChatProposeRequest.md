
# ChatProposeRequest


## Properties

Name | Type
------------ | -------------
`config_id` | string
`history` | [Array&lt;ChatMessage&gt;](ChatMessage.md)
`message` | string

## Example

```typescript
import type { ChatProposeRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config_id": null,
  "history": null,
  "message": null,
} satisfies ChatProposeRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatProposeRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


