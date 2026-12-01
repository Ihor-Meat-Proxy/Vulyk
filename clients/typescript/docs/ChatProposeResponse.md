
# ChatProposeResponse


## Properties

Name | Type
------------ | -------------
`answer` | string
`clarify_question` | string
`confirmation_prompt` | string
`kind` | [ChatResponseKind](ChatResponseKind.md)
`model` | string
`proposal` | [ChatProposal](ChatProposal.md)
`provider` | string

## Example

```typescript
import type { ChatProposeResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "answer": null,
  "clarify_question": null,
  "confirmation_prompt": null,
  "kind": null,
  "model": null,
  "proposal": null,
  "provider": null,
} satisfies ChatProposeResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatProposeResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


